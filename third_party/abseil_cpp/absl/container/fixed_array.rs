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

use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::memory::memory::{
    ConstructRange_53ac, ConstructRange_allocator_InstCond_InstCond_ptr, ConstructRange_allocator_i32_i32_ptr_i32,
};
use crate::src::copies::lib::__memory::allocator::{allocator_i32, allocator_string_view};
use crate::src::copies::lib::__memory::allocator_traits::{
    allocator_traits_allocator_i32, allocator_traits_allocator_string_view,
};
use crate::test_::unittests::copies::lib::__memory::allocator::allocator_InstCond;
use crate::test_::unittests::copies::lib::__memory::allocator_traits::allocator_traits_allocator_InstCond;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::compressed_tuple::{
    CompressedTuple_usize_allocator_InstCond, CompressedTuple_usize_allocator_i32,
    CompressedTuple_usize_allocator_string_view,
};
use crate::third_party::re2::src::re2::onepass::InstCond;

pub const kFixedArrayUseDefault: usize = usize::MAX;

// -----------------------------------------------------------------------------
// FixedArray
// -----------------------------------------------------------------------------
//
// A `FixedArray` provides a run-time fixed-size array, allocating a small array
// inline for efficiency.
//
// Most users should not specify the `N` template parameter and let `FixedArray`
// automatically determine the number of elements to store inline based on
// `sizeof(T)`. If `N` is specified, the `FixedArray` implementation will use
// inline storage for arrays with a length <= `N`.
//
// Note that a `FixedArray` constructed with a `size_type` argument will
// default-initialize its values by leaving trivially constructible types
// uninitialized (e.g. int, int[4], double), and others default-constructed.
// This matches the behavior of c-style arrays and `std::array`, but not
// `std::vector`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedArray_i32_128 {
    pub storage_: FixedArray_i32_128_Storage,
}

impl rt::Destroy for FixedArray_i32_128 {
    #[inline(always)]
    unsafe fn destroy(this: *mut FixedArray_i32_128) { FixedArray_i32_128::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedArray_InstCond_64 {
    pub storage_: FixedArray_InstCond_64_Storage,
}

impl rt::Destroy for FixedArray_InstCond_64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut FixedArray_InstCond_64) { FixedArray_InstCond_64::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedArray_string_view_17 {
    pub storage_: FixedArray_string_view_17_Storage,
}

impl rt::Destroy for FixedArray_string_view_17 {
    #[inline(always)]
    unsafe fn destroy(this: *mut FixedArray_string_view_17) { FixedArray_string_view_17::dtor(this) }
}

impl FixedArray_i32_128 {
    // 48 bytes of inline elements plus the size and data pointer keep a default
    // FixedArray with a stateless allocator within one 64-byte cache line.
    // Larger default buffers waste memory in heap-resident objects that hold few
    // elements or allocate out of line.
    pub const kInlineBytesDefault: usize = 48;
}

impl FixedArray_InstCond_64 {
    pub const kInlineBytesDefault: usize = 48;
}

impl FixedArray_string_view_17 {
    pub const kInlineBytesDefault: usize = 48;
}

impl FixedArray_InstCond_64 {
    #[inline]
    pub unsafe fn DefaultConstructorIsNonTrivial() -> bool { false }
}

impl FixedArray_string_view_17 {
    #[inline]
    pub unsafe fn DefaultConstructorIsNonTrivial() -> bool { true }
}

impl FixedArray_i32_128 {
    pub const inline_elements: usize =
        if 128 == kFixedArrayUseDefault { Self::kInlineBytesDefault / size_of::<i32>() } else { 128 };
}

impl FixedArray_InstCond_64 {
    pub const inline_elements: usize =
        if 64 == kFixedArrayUseDefault { Self::kInlineBytesDefault / size_of::<InstCond>() } else { 64 };
}

impl FixedArray_string_view_17 {
    pub const inline_elements: usize =
        if 17 == kFixedArrayUseDefault { Self::kInlineBytesDefault / size_of::<string_view>() } else { 17 };
}

impl FixedArray_InstCond_64 {
    // Creates an array object that can store `n` elements.
    // Note that trivially constructible elements will be uninitialized.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, n: usize, a: allocator_InstCond) {
        FixedArray_InstCond_64_Storage::ctor(&raw mut (*this).storage_, n, a);
        if Self::DefaultConstructorIsNonTrivial() {
            ConstructRange_allocator_InstCond_InstCond_ptr(
                FixedArray_InstCond_64_Storage::alloc_(&raw mut (*this).storage_),
                FixedArray_InstCond_64_Storage::begin(&raw const (*this).storage_),
                FixedArray_InstCond_64_Storage::end(&raw const (*this).storage_),
            );
        }
    }
}

impl FixedArray_string_view_17 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, n: usize, a: allocator_string_view) {
        FixedArray_string_view_17_Storage::ctor(&raw mut (*this).storage_, n, a);
        if Self::DefaultConstructorIsNonTrivial() {
            ConstructRange_53ac(
                FixedArray_string_view_17_Storage::alloc_(&raw mut (*this).storage_),
                FixedArray_string_view_17_Storage::begin(&raw const (*this).storage_),
                FixedArray_string_view_17_Storage::end(&raw const (*this).storage_),
            );
        }
    }
}

impl FixedArray_i32_128 {
    // Creates an array initialized with `n` copies of `val`.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, n: usize, val: *const i32, a: allocator_i32) {
        FixedArray_i32_128_Storage::ctor(&raw mut (*this).storage_, n, a);
        ConstructRange_allocator_i32_i32_ptr_i32(
            FixedArray_i32_128_Storage::alloc_(&raw mut (*this).storage_),
            FixedArray_i32_128_Storage::begin(&raw const (*this).storage_),
            FixedArray_i32_128_Storage::end(&raw const (*this).storage_),
            val,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FixedArray_i32_128_Storage::dtor(&raw mut (*this).storage_); }
}

impl FixedArray_InstCond_64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FixedArray_InstCond_64_Storage::dtor(&raw mut (*this).storage_); }
}

impl FixedArray_string_view_17 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FixedArray_string_view_17_Storage::dtor(&raw mut (*this).storage_); }
}

impl FixedArray_i32_128 {
    // Overload of FixedArray::data() to return a T* pointer to elements of the
    // fixed array. This pointer can be used to access and modify the contained
    // elements.
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i32 {
        Self::AsValueType(FixedArray_i32_128_Storage::begin(&raw const (*this).storage_))
    }
}

impl FixedArray_InstCond_64 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut InstCond {
        Self::AsValueType(FixedArray_InstCond_64_Storage::begin(&raw const (*this).storage_))
    }
}

impl FixedArray_string_view_17 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut string_view {
        Self::AsValueType(FixedArray_string_view_17_Storage::begin(&raw const (*this).storage_))
    }
}

impl FixedArray_i32_128 {
    #[inline]
    pub unsafe fn AsValueType(ptr: *mut i32) -> *mut i32 { ptr }
}

impl FixedArray_InstCond_64 {
    #[inline]
    pub unsafe fn AsValueType(ptr: *mut InstCond) -> *mut InstCond { ptr }
}

impl FixedArray_string_view_17 {
    #[inline]
    pub unsafe fn AsValueType(ptr: *mut string_view) -> *mut string_view { ptr }
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct FixedArray_i32_128_NonEmptyInlinedStorage {
    pub buff_: [u8; 512],
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct FixedArray_InstCond_64_NonEmptyInlinedStorage {
    pub buff_: [u8; 512],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct FixedArray_string_view_17_NonEmptyInlinedStorage {
    pub buff_: [u8; 272],
}

impl FixedArray_i32_128_NonEmptyInlinedStorage {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i32 { &raw mut (*this).buff_ as *mut i32 }
}

impl FixedArray_InstCond_64_NonEmptyInlinedStorage {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut InstCond { &raw mut (*this).buff_ as *mut InstCond }
}

impl FixedArray_string_view_17_NonEmptyInlinedStorage {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut string_view { &raw mut (*this).buff_ as *mut string_view }
}

// Storage
//
// An instance of Storage manages the inline and out-of-line memory for
// instances of FixedArray. This guarantees that even when construction of
// individual elements fails in the FixedArray constructor body, the
// destructor for Storage will still be called and out-of-line memory will be
// properly deallocated.
//
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedArray_i32_128_Storage {
    pub base: FixedArray_i32_128_NonEmptyInlinedStorage,
    // `CompressedTuple` takes advantage of EBCO for stateless `allocator_type`s
    pub size_alloc_: CompressedTuple_usize_allocator_i32,
    pub data_: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedArray_InstCond_64_Storage {
    pub base: FixedArray_InstCond_64_NonEmptyInlinedStorage,
    // `CompressedTuple` takes advantage of EBCO for stateless `allocator_type`s
    pub size_alloc_: CompressedTuple_usize_allocator_InstCond,
    pub data_: *mut InstCond,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedArray_string_view_17_Storage {
    pub base: FixedArray_string_view_17_NonEmptyInlinedStorage,
    // `CompressedTuple` takes advantage of EBCO for stateless `allocator_type`s
    pub size_alloc_: CompressedTuple_usize_allocator_string_view,
    pub data_: *mut string_view,
}

impl FixedArray_i32_128_Storage {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, n: usize, a: allocator_i32) {
        (*this).size_alloc_ = CompressedTuple_usize_allocator_i32::new_usize_ref_allocator_i32_ref_1(n, a);
        (*this).data_ = Self::InitializeData(this);
    }
}

impl FixedArray_InstCond_64_Storage {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, n: usize, a: allocator_InstCond) {
        (*this).size_alloc_ = CompressedTuple_usize_allocator_InstCond::new_usize_ref_d195(n, a);
        (*this).data_ = Self::InitializeData(this);
    }
}

impl FixedArray_string_view_17_Storage {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, n: usize, a: allocator_string_view) {
        (*this).size_alloc_ = CompressedTuple_usize_allocator_string_view::new_usize_ref_96d1(n, a);
        (*this).data_ = Self::InitializeData(this);
    }
}

impl FixedArray_i32_128_Storage {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !Self::UsingInlinedStorage(Self::size(this)) {
            allocator_traits_allocator_i32::deallocate(
                Self::alloc_(this),
                FixedArray_i32_128::AsValueType(Self::begin(this)),
                Self::size(this),
            );
        }
    }
}

impl FixedArray_InstCond_64_Storage {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !Self::UsingInlinedStorage(Self::size(this)) {
            allocator_traits_allocator_InstCond::deallocate(
                Self::alloc_(this),
                FixedArray_InstCond_64::AsValueType(Self::begin(this)),
                Self::size(this),
            );
        }
    }
}

impl FixedArray_string_view_17_Storage {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !Self::UsingInlinedStorage(Self::size(this)) {
            allocator_traits_allocator_string_view::deallocate(
                Self::alloc_(this),
                FixedArray_string_view_17::AsValueType(Self::begin(this)),
                Self::size(this),
            );
        }
    }
}

impl FixedArray_i32_128_Storage {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        *CompressedTuple_usize_allocator_i32::get_0(&raw const (*this).size_alloc_)
    }
}

impl FixedArray_InstCond_64_Storage {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        *CompressedTuple_usize_allocator_InstCond::get_0(&raw const (*this).size_alloc_)
    }
}

impl FixedArray_string_view_17_Storage {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        *CompressedTuple_usize_allocator_string_view::get_0(&raw const (*this).size_alloc_)
    }
}

impl FixedArray_i32_128_Storage {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> *mut i32 { (*this).data_ }
}

impl FixedArray_InstCond_64_Storage {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> *mut InstCond { (*this).data_ }
}

impl FixedArray_string_view_17_Storage {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> *mut string_view { (*this).data_ }
}

impl FixedArray_i32_128_Storage {
    #[inline]
    pub unsafe fn end(this: *const Self) -> *mut i32 { Self::begin(this).add(Self::size(this)) }
}

impl FixedArray_InstCond_64_Storage {
    #[inline]
    pub unsafe fn end(this: *const Self) -> *mut InstCond { Self::begin(this).add(Self::size(this)) }
}

impl FixedArray_string_view_17_Storage {
    #[inline]
    pub unsafe fn end(this: *const Self) -> *mut string_view { Self::begin(this).add(Self::size(this)) }
}

impl FixedArray_i32_128_Storage {
    #[inline]
    pub unsafe fn alloc_(this: *mut Self) -> *mut allocator_i32 {
        CompressedTuple_usize_allocator_i32::get_1(&raw mut (*this).size_alloc_)
    }
}

impl FixedArray_InstCond_64_Storage {
    #[inline]
    pub unsafe fn alloc_(this: *mut Self) -> *mut allocator_InstCond {
        CompressedTuple_usize_allocator_InstCond::get_1(&raw mut (*this).size_alloc_)
    }
}

impl FixedArray_string_view_17_Storage {
    #[inline]
    pub unsafe fn alloc_(this: *mut Self) -> *mut allocator_string_view {
        CompressedTuple_usize_allocator_string_view::get_1(&raw mut (*this).size_alloc_)
    }
}

impl FixedArray_i32_128_Storage {
    #[inline]
    pub unsafe fn UsingInlinedStorage(n: usize) -> bool { n <= FixedArray_i32_128::inline_elements }
}

impl FixedArray_InstCond_64_Storage {
    #[inline]
    pub unsafe fn UsingInlinedStorage(n: usize) -> bool { n <= FixedArray_InstCond_64::inline_elements }
}

impl FixedArray_string_view_17_Storage {
    #[inline]
    pub unsafe fn UsingInlinedStorage(n: usize) -> bool { n <= FixedArray_string_view_17::inline_elements }
}

impl FixedArray_i32_128_Storage {
    #[inline]
    pub unsafe fn InitializeData(this: *mut Self) -> *mut i32 {
        if Self::UsingInlinedStorage(Self::size(this)) {
            FixedArray_i32_128_NonEmptyInlinedStorage::data(this as *mut FixedArray_i32_128_NonEmptyInlinedStorage)
        } else {
            allocator_traits_allocator_i32::allocate(Self::alloc_(this), Self::size(this))
        }
    }
}

impl FixedArray_InstCond_64_Storage {
    #[inline]
    pub unsafe fn InitializeData(this: *mut Self) -> *mut InstCond {
        if Self::UsingInlinedStorage(Self::size(this)) {
            FixedArray_InstCond_64_NonEmptyInlinedStorage::data(
                this as *mut FixedArray_InstCond_64_NonEmptyInlinedStorage,
            )
        } else {
            allocator_traits_allocator_InstCond::allocate(Self::alloc_(this), Self::size(this))
        }
    }
}

impl FixedArray_string_view_17_Storage {
    #[inline]
    pub unsafe fn InitializeData(this: *mut Self) -> *mut string_view {
        if Self::UsingInlinedStorage(Self::size(this)) {
            FixedArray_string_view_17_NonEmptyInlinedStorage::data(
                this as *mut FixedArray_string_view_17_NonEmptyInlinedStorage,
            )
        } else {
            allocator_traits_allocator_string_view::allocate(Self::alloc_(this), Self::size(this))
        }
    }
}
